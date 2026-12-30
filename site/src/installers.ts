export type Installer = "silicon" | "intel" | "windows" | "linux";
export type InstallerLinks = Readonly<Record<Installer, URL>>;
