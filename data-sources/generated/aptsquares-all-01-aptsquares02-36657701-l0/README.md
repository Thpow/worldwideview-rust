# AptSquares All 01 — Apt Squares02

WorldWideView Rust data-source package for `arcgis.366577013b8d.l0`.

ArcGIS FeatureServer layer 'AptSquares02' from 'AptSquares_All 01'. third round of data vis with all RTL apt data. Data not final; some cleaning remains. displacement duration cleaned. popups cleaned. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=366577013b8d4f6abab85044105e9c6b
- Service: https://services3.arcgis.com/tuNLpt6Wfhd22qmO/arcgis/rest/services/AptSquares_All_01/FeatureServer
- Layer: `AptSquares02` (`esriGeometryPolygon`)
- Owner: `hb98_AUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
