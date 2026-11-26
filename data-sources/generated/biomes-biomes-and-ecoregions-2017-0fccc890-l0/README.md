# Biomes — Biomes and Ecoregions 2017

WorldWideView Rust data-source package for `arcgis.0fccc890adc7.l0`.

ArcGIS FeatureServer layer 'Biomes and Ecoregions 2017' from 'Biomes'. Use this 2017 map layer from RESOLVE to visualize the characteristics of Earth’s biomes, such as forests, grasslands, mangroves, and ice.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0fccc890adc74032acc60ff7a66005f7
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Resolve_Ecoregions/FeatureServer
- Layer: `Biomes and Ecoregions 2017` (`esriGeometryPolygon`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
