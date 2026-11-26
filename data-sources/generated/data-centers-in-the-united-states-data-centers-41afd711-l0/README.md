# Data Centers in the United States — Data Centers

WorldWideView Rust data-source package for `arcgis.41afd711ce9a.l0`.

ArcGIS FeatureServer layer 'Data Centers' from 'Data Centers in the United States'. A point layer of data center facilities with location, operational, capacity, power, cooling, and source information for site inventory and research. Data is downloaded from FracTracker Alliance's U.S. Data Centers Tracker and is updated daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41afd711ce9a45609bb8c84c3f44beb8
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/Data_Centers/FeatureServer
- Layer: `Data Centers` (`esriGeometryPoint`)
- Owner: `stevenaviles_UO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
