# Border Proximity Analysis — a9b21b1e

WorldWideView Rust data-source package for `arcgis.b58a8ae4d4c7.l0`.

ArcGIS FeatureServer layer 'a9b21b1e' from 'Border Proximity Analysis'. Conflict events since October 7, 2023 in Lebanon and Occupied Palestine. 'NEAR_DIST' column measures the distance in meters above or below the border for each strike. Modified from ACLED data (https://acleddata.com/). Typically updated on Tuesdays.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b58a8ae4d4c748a794cfb7bb8e547855
- Service: https://services3.arcgis.com/tuNLpt6Wfhd22qmO/arcgis/rest/services/Border_Proximity_Analysis/FeatureServer
- Layer: `a9b21b1e` (`esriGeometryPoint`)
- Owner: `hb98_AUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
