# Perpetual Planet Mount Everest Expedition — Peaks

WorldWideView Rust data-source package for `arcgis.504a23373ab8.l0`.

ArcGIS FeatureServer layer 'Peaks' from 'Perpetual Planet Mount Everest Expedition'. The highest point in the world is hugely important to scientists studying climate change. Scientists with the National Geographic and Rolex Perpetual Planet Everest Expedition are researching climate change, weather, water resources, and changes to plant, insect, and wildlife populations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=504a23373ab84536b7760c0add1e0c1c
- Service: https://services3.arcgis.com/AdYB7LvDmN7hzWUb/arcgis/rest/services/Perpetual_Planet_Everest_Data/FeatureServer
- Layer: `Peaks` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
