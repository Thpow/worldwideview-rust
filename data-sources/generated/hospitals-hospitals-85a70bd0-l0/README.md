# Hospitals (LCCOpenData)

WorldWideView Rust data-source package for `arcgis.85a70bd0e0b8.l0`.

ArcGIS FeatureServer layer 'Hospitals' from 'Hospitals'. Locations of hospitals in Lancashire

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85a70bd0e0b84477954238f9ca046729
- Service: https://services-eu1.arcgis.com/9MmxkLJT84uEwsJx/arcgis/rest/services/Hospitals/FeatureServer
- Layer: `Hospitals` (`esriGeometryPoint`)
- Owner: `LCCOpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
