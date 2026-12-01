import CustosCore
import Darwin
import Foundation

public struct DirectoryPage: Sendable {
    public var entries: [CatalogEntry]
    public var descent: [DirectoryJob]
    public var gaps: [CoverageGap]

    public init(entries: [CatalogEntry], descent: [DirectoryJob], gaps: [CoverageGap]) {
        self.entries = entries
        self.descent = descent
        self.gaps = gaps
    }
}

public enum PreparedRoot: Sendable {
    case failed(CoverageGap)
    case ready(job: DirectoryJob, entry: CatalogEntry, notes: [CoverageNote])
}

/// Metadata-only directory listing. File contents are not read.
public struct DirectoryLister: Sendable {
    public init() {}

    public func prepareRoot(path: String) -> PreparedRoot {
        var listed = stat()
        guard lstat(path, &listed) == 0 else {
            return .failed(.rootUnavailable(code: errno))
        }
        var notes: [CoverageNote] = []
        var openPath = path
        if listed.st_mode & S_IFMT == S_IFLNK {
            guard let resolved = resolve(path) else {
                return .failed(.rootUnavailable(code: errno))
            }
            notes.append(.rootSymlinkFollowed(resolvedPath: resolved))
            openPath = resolved
        }
        var followed = stat()
        guard stat(openPath, &followed) == 0 else {
            return .failed(.rootUnavailable(code: errno))
        }
        guard followed.st_mode & S_IFMT == S_IFDIR else {
            return .failed(.notDirectory)
        }
        let identity = FileIdentity(device: UInt64(followed.st_dev), inode: UInt64(followed.st_ino))
        let entry = CatalogEntry(
            relativePath: "",
            name: directoryName(openPath),
            identity: identity,
            kind: .directory,
            logicalBytes: 0,
            allocatedBytes: nil,
            linkCount: Int(followed.st_nlink),
            depth: 0
        )
        let job = DirectoryJob(path: openPath, relativePath: "", depth: 0, identity: identity)
        return .ready(job: job, entry: entry, notes: notes)
    }

    public func list(job: DirectoryJob) -> DirectoryPage {
        let fileDescriptor = Darwin.open(job.path, O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW)
        if fileDescriptor < 0 {
            let code = errno
            if code == ELOOP {
                return DirectoryPage(entries: [], descent: [], gaps: [.descentRefused(path: job.relativePath)])
            }
            if code == EACCES || code == EPERM {
                return DirectoryPage(entries: [], descent: [], gaps: [.accessDenied(path: job.relativePath)])
            }
            return DirectoryPage(entries: [], descent: [], gaps: [.listingFailed(path: job.relativePath, code: code)])
        }
        guard let directory = fdopendir(fileDescriptor) else {
            let code = errno
            Darwin.close(fileDescriptor)
            return DirectoryPage(entries: [], descent: [], gaps: [.listingFailed(path: job.relativePath, code: code)])
        }
        defer { closedir(directory) }

        var opened = stat()
        guard fstat(fileDescriptor, &opened) == 0 else {
            return DirectoryPage(entries: [], descent: [], gaps: [.listingFailed(path: job.relativePath, code: errno)])
        }
        let openedIdentity = FileIdentity(device: UInt64(opened.st_dev), inode: UInt64(opened.st_ino))
        guard openedIdentity == job.identity else {
            return DirectoryPage(entries: [], descent: [], gaps: [.identityChanged(path: job.relativePath)])
        }

        var entries: [CatalogEntry] = []
        var descent: [DirectoryJob] = []
        var gaps: [CoverageGap] = []
        var sawStatFailure = false
        var sawUnreadableName = false
        var statFailureCode: Int32 = 0

        while true {
            errno = 0
            guard let pointer = readdir(directory) else {
                if errno != 0 {
                    gaps.append(.listingFailed(path: job.relativePath, code: errno))
                }
                break
            }
            var dent = pointer.pointee
            guard dent.d_namlen > 0 else { continue }
            let child = withUnsafePointer(to: &dent.d_name) { namePointer -> ChildRecord? in
                namePointer.withMemoryRebound(to: CChar.self, capacity: Int(dent.d_namlen) + 1) { cString in
                    if isDotOrDotDot(cString) { return nil }
                    var info = stat()
                    if fstatat(fileDescriptor, cString, &info, AT_SYMLINK_NOFOLLOW) != 0 {
                        statFailureCode = errno
                        sawStatFailure = true
                        return nil
                    }
                    guard let name = String(validatingCString: cString) else {
                        sawUnreadableName = true
                        return nil
                    }
                    return ChildRecord(name: name, info: info)
                }
            }
            guard let child else { continue }
            let relative = childRelative(parent: job.relativePath, name: child.name)
            let kind = kind(of: child.info.st_mode)
            let allocated = allocatedBytes(child.info)
            let entry = CatalogEntry(
                relativePath: relative,
                name: child.name,
                identity: FileIdentity(device: UInt64(child.info.st_dev), inode: UInt64(child.info.st_ino)),
                kind: kind,
                logicalBytes: kind == .regular ? Int64(child.info.st_size) : 0,
                allocatedBytes: kind == .regular ? allocated : nil,
                linkCount: Int(child.info.st_nlink),
                depth: job.depth + 1
            )
            entries.append(entry)
            if kind == .directory {
                if child.info.st_dev != opened.st_dev {
                    gaps.append(.volumeBoundary(path: relative))
                } else {
                    descent.append(
                        DirectoryJob(
                            path: childPath(parent: job.path, name: child.name),
                            relativePath: relative,
                            depth: job.depth + 1,
                            identity: entry.identity
                        )
                    )
                }
            }
        }
        if sawUnreadableName {
            gaps.append(.unreadableName(parentPath: job.relativePath))
        }
        if sawStatFailure {
            gaps.append(.listingFailed(path: job.relativePath, code: statFailureCode))
        }
        return DirectoryPage(entries: entries, descent: descent, gaps: gaps)
    }

    private func resolve(_ path: String) -> String? {
        path.withCString { cString in
            guard let pointer = realpath(cString, nil) else { return nil }
            defer { free(pointer) }
            return String(cString: pointer)
        }
    }

    private func directoryName(_ path: String) -> String {
        if path == "/" { return "/" }
        return URL(fileURLWithPath: path).lastPathComponent
    }

    private func isDotOrDotDot(_ name: UnsafePointer<CChar>) -> Bool {
        if name[0] == 46 && name[1] == 0 { return true }
        if name[0] == 46 && name[1] == 46 && name[2] == 0 { return true }
        return false
    }

    private func kind(of mode: mode_t) -> EntryKind {
        switch mode & S_IFMT {
        case S_IFREG: .regular
        case S_IFDIR: .directory
        case S_IFLNK: .symlink
        default: .other
        }
    }

    private func allocatedBytes(_ info: stat) -> Int64? {
        let blocks = Int64(info.st_blocks)
        guard blocks >= 0 else { return nil }
        return blocks * 512
    }

    private func childPath(parent: String, name: String) -> String {
        if parent == "/" { return "/" + name }
        return parent + "/" + name
    }

    private func childRelative(parent: String, name: String) -> String {
        if parent.isEmpty { return name }
        return parent + "/" + name
    }
}

private struct ChildRecord {
    var name: String
    var info: stat
}
