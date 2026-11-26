# Ok Wind Farms

WorldWideView Rust data-source package for `arcgis.969a1b57578b.l0`.

ArcGIS FeatureServer layer 'Wind Farms' from 'Ok Wind Farms'. Oklahoma Wind Farms

- ArcGIS item: https://www.arcgis.com/home/item.html?id=969a1b57578b4ac999aca3447bd796d5
- Service: https://services6.arcgis.com/RBtoEUQ2lmN0K3GY/arcgis/rest/services/Ok_Wind_Farms/FeatureServer
- Layer: `Wind Farms` (`esriGeometryPoint`)
- Owner: `OKDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
