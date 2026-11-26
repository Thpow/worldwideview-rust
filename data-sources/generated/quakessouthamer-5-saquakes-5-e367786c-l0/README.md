# Quakes South Amer 5 — SAQuakes 5

WorldWideView Rust data-source package for `arcgis.e367786cd8e5.l0`.

ArcGIS FeatureServer layer 'SAQuakes_5' from 'QuakesSouthAmer_5'. Earthquakes along South American Pacific boundary from 1997-2007 with magnitude greater than 5.0

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e367786cd8e54ff89cd0a9262b1b3e25
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/QuakesSouthAmer_5/FeatureServer
- Layer: `SAQuakes_5` (`esriGeometryPoint`)
- Owner: `Esri_TESS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
