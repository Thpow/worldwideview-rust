# NEFSC Marine Mammals Distribution Layers 2021 — All Mammal Data

WorldWideView Rust data-source package for `arcgis.a688ddf6c103.l0`.

ArcGIS FeatureServer layer 'All_Mammal_Data' from 'NEFSC_Marine_Mammals_Distribution_Layers_2021'. This data was created by NOAA NEFSC for the purpose of displaying abundance estimates of marine mammals.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a688ddf6c1034f3c958fff9979d25b83
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NEFSC_Marine_Mammals_Distribution_Layers_2021/FeatureServer
- Layer: `All_Mammal_Data` (`esriGeometryPolygon`)
- Owner: `nmfs.nefsc_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
