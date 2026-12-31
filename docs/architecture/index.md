# Architecture

* [Layers](layers.md) - How the DDD layered architecture divides the code, which way dependencies point, the ports, and the extension points.
* [Sync strategy](sync-strategy.md) - How the app learns about activity on GitHub, with the fetch interval, the fetch steps, and failure handling.
* [Update check](update-check.md) - How the app checks for a newer stable version and remembers which version it announced.
* [GitHub integration](github-integration.md) - The fields fetched, authentication, token storage, and what to swap when another host is added.
* [Platform constraints](platform-constraints.md) - What Tauri and each OS can and cannot do, as confirmed in official documentation.
