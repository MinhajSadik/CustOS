import os
import sys
from pathlib import Path


class Tree:
    def __init__(self, root):
        self.root = root
        self.entries = 0

    def directory(self, path):
        path.mkdir(exist_ok=False)
        self.entries += 1
        return path

    def file(self, path, size=0):
        with open(path, "xb") as stream:
            if size:
                stream.write(b"x" * size)
        self.entries += 1
        return path


def project(tree, parent, index):
    base = tree.directory(parent / f"project-{index:03d}")
    tree.file(base / "README.md", 256)
    tree.file(base / ".env", 32)
    tree.file(base / "cache.sqlite", 4096)
    src = tree.directory(base / "src")
    for module in range(8):
        folder = tree.directory(src / f"module-{module}")
        for number in range(60):
            tree.file(folder / f"file-{number}.txt", 64 if number % 8 == 0 else 0)
    modules = tree.directory(base / "node_modules")
    for package in range(25):
        folder = tree.directory(modules / f"package-{package}")
        tree.file(folder / "package.json", 128)
        lib = tree.directory(folder / "lib")
        for number in range(18):
            tree.file(lib / f"part-{number}.js", 0)
    git = tree.directory(base / ".git")
    tree.file(git / "HEAD", 21)
    objects = tree.directory(git / "objects")
    for bucket in range(16):
        folder = tree.directory(objects / f"{bucket:02x}")
        for number in range(12):
            tree.file(folder / f"object-{number}", 0)
    build = tree.directory(base / "build")
    for number in range(60):
        tree.file(build / f"artifact-{number}.o", 0)


def agents(tree, parent):
    home = tree.directory(parent / "home")
    claude = tree.directory(home / ".claude")
    tree.file(claude / "settings.json", 2)
    tree.file(claude / "history.jsonl", 0)
    projects = tree.directory(claude / "projects")
    for index in range(5):
        folder = tree.directory(projects / f"proj-{index}")
        for session in range(6):
            tree.file(folder / f"session-{session}.jsonl", 0)
        tree.file(folder / "session-0.orphaned-1.jsonl", 0)
        memory = tree.directory(folder / "memory")
        tree.file(memory / "MEMORY.md", 0)
    history = tree.directory(claude / "file-history")
    for index in range(4):
        folder = tree.directory(history / f"s{index}")
        tree.file(folder / "snapshot", 0)
    codex = tree.directory(home / ".codex")
    tree.file(codex / "config.toml", 0)
    tree.file(codex / "auth.json", 0)
    tree.file(codex / "history.jsonl", 0)
    day = codex / "sessions" / "2026" / "12" / "01"
    for folder in (codex / "sessions", codex / "sessions" / "2026", codex / "sessions" / "2026" / "12", day):
        tree.directory(folder)
    for index in range(8):
        tree.file(day / f"rollout-{index}.jsonl", 0)
    scratch = parent / "tmp" / "claude-501" / "demo" / "session" / "scratchpad"
    for folder in (parent / "tmp", parent / "tmp" / "claude-501", parent / "tmp" / "claude-501" / "demo", parent / "tmp" / "claude-501" / "demo" / "session", scratch):
        tree.directory(folder)
    tree.file(scratch / "draft.txt", 16)


def accounting(tree, parent):
    links = tree.directory(parent / "links")
    dense = tree.file(links / "dense", 16384)
    os.link(dense, links / "alias")
    tree.entries += 1
    with open(links / "sparse", "xb") as stream:
        stream.truncate(8 * 1024 * 1024)
    tree.entries += 1
    os.symlink("../workspace", links / "workspace-link")
    tree.entries += 1


def main():
    if len(sys.argv) not in (2, 3):
        raise SystemExit("usage: make_tree.py NEW_DIRECTORY [PROJECTS]")
    target = Path(sys.argv[1])
    projects = int(sys.argv[2]) if len(sys.argv) == 3 else 70
    if not target.parent.is_dir():
        raise SystemExit("the parent directory must exist")
    target.mkdir(exist_ok=False)
    tree = Tree(target)
    workspace = tree.directory(target / "workspace")
    for index in range(projects):
        project(tree, workspace, index)
    agents(tree, target)
    accounting(tree, target)
    print(f"{tree.entries + 1} entries including the root at {target}")


if __name__ == "__main__":
    main()
