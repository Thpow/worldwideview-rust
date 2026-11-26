# New Jersey Railroad Network — Light Rail Station

WorldWideView Rust data-source package for `arcgis.9b7498a04a61.l0`.

ArcGIS FeatureServer layer 'Light Rail Station' from 'New Jersey Railroad Network'. NJ TRANSIT Rail, Light Rail, and Subway Currently Operated Right-of-Way lines, with connecting PATH and PATCO Rail

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b7498a04a6146ff859c07ac242ccbd1
- Service: https://services.arcgis.com/HggmsDF7UJsNN1FK/arcgis/rest/services/NJRailRoadNetworkOpenData/FeatureServer
- Layer: `Light Rail Station` (`esriGeometryPoint`)
- Owner: `NJDOTGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
