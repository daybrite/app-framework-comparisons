# AndroidX source and changes

Copyright The Android Open Source Project. The [Apache License 2.0](../LICENSE) covers the upstream files. The original copyright notices identify their years.

The reference uses AndroidX revision [59e7de54f22f](https://github.com/androidx/androidx/tree/59e7de54f22fdc8ca59857900c311a8906aad702/compose/material3). The [component and example registries](https://github.com/androidx/androidx/tree/59e7de54f22fdc8ca59857900c311a8906aad702/compose/material3/material3/integration-tests/material3-catalog/src/main/java/androidx/compose/material3/catalog/library/model) supply the order and example functions. Only the example registry compiles into the reference app. The component registry is input to the comparison generator.

The sample sources come from the Material 3, adaptive and adaptive navigation suite sample modules. The five photographs and descriptions are the carousel resources from [material3/samples](https://github.com/androidx/androidx/tree/59e7de54f22fdc8ca59857900c311a8906aad702/compose/material3/material3/samples/src/main/res). The Day example uses the same photographs. The Gradle wrapper comes from the Reply reference.

Daybrite replaced the AndroidX integration-test host with a standalone browser and supplied the source URL constants. The sample bodies, including their original demonstration text, remain upstream examples with the following build adaptations.

- Removed the documentation-only Sampled annotations and imports.
- Used the published CarouselParallaxScrollEffectState name and explicit experimental opt-in in CarouselSamples.
- Omitted the optional rounded shape on AnimatedPane in ThreePaneScaffoldSample.
- Used the published defaults for overshoot and fling in ScrollFieldSamples. The two examples cannot demonstrate the newer customization parameters with this artifact.

The browser flags the pane and scroll-field differences on the affected pages. It uses the Material 3 library version in [the app build](../app/build.gradle.kts). It does not build the entire AndroidX tree.
