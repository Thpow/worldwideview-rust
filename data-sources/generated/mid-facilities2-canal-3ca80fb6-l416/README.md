# MID Facilities2 — Canal

WorldWideView Rust data-source package for `arcgis.3ca80fb62935.l416`.

ArcGIS FeatureServer layer 'Canal' from 'MID Facilities2'. Line and polygon data showing the location of the Minidoka Irrigation District's facilities. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3ca80fb629354b508433a6b3729a9d8f
- Service: https://services7.arcgis.com/gs12e7BchRLHYD6P/arcgis/rest/services/MID_Facilities2/FeatureServer
- Layer: `Canal` (`esriGeometryPolyline`)
- Owner: `gis_minidokairr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
