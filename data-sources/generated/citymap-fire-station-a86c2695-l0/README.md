# CityMap — Fire station

WorldWideView Rust data-source package for `arcgis.a86c26952f15.l0`.

ArcGIS FeatureServer layer 'Fire station' from 'CityMap'. City Map for EOC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a86c26952f154befaea4b980777e6482
- Service: https://services2.arcgis.com/AhHMUmDoudKVXiUl/arcgis/rest/services/CityMap/FeatureServer
- Layer: `Fire station` (`esriGeometryPoint`)
- Owner: `pbeilin9`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
