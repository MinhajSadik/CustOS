public enum CustosContract {
    /// Read-only macOS slice. Mutation stays off until a qualified class passes P5 and P6.
    public static let mutationEnabled = false
    public static let ruleVersion = "custos.rules.v1"
    public static let stateSchemaVersion = 1
    public static let productVersion = "0.1.0"
    public static let maximumDirectoryWorkers = 2
    public static let maximumCatalogEntries = 100_000
    public static let maximumScanDepth = 256
}
