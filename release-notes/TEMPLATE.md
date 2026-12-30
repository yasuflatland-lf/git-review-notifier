<!--
Copy this file to release-notes/v<version>.md. docs/engineering/releases.md has the rules.
Replace everything in angle brackets. Delete this comment and any section with nothing in it.
Keep Summary, Downloads, and Requirements.
-->

## Summary

<One or two sentences on what this release changes for users.>

### What you can do

- **<Feature name>.** <What the user does and what happens.>

### Fixes

- <What used to go wrong, and what happens now.>

### What works differently

- <Behavior that changed in a way users will notice.>

### Before you update

- <What users must do or know first.>
- The builds are not signed, so macOS and Windows may stop the app the first time. [Getting started](https://github.com/yasuflatland-lf/git-review-notifier#getting-started) explains how to open it.

### Downloads

| System               | File                                                                                                                                       |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| macOS, Apple silicon | `git-review-notifier_<version>_aarch64.dmg`                                                                                                |
| macOS, Intel         | `git-review-notifier_<version>_x64.dmg`                                                                                                    |
| Windows, x86_64      | `git-review-notifier_<version>_x64-setup.exe` or `git-review-notifier_<version>_x64_en-US.msi`                                             |
| Linux, x86_64        | `git-review-notifier_<version>_amd64.AppImage`, `git-review-notifier_<version>_amd64.deb`, or `git-review-notifier-<version>-1.x86_64.rpm` |

The `.app.tar.gz` files hold the macOS app without a disk image.

### Requirements

- macOS, or Windows or Linux on x86_64
- An account on github.com
