# Kansas Cell Towers — KS Cellular

WorldWideView Rust data-source package for `arcgis.d35f79cc1550.l0`.

ArcGIS FeatureServer layer 'KS_Cellular' from 'Kansas Cell Towers'. Cellular tower locations in Kansas from the Federal Communications Commission. Cellular tower locations as recorded by the Federal Communications Commission, extracted from the FCC Universal Licensing System Database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d35f79cc15504674989dcce5638d6b6c
- Service: https://services1.arcgis.com/q2CglofYX6ACNEeu/arcgis/rest/services/KS_Cellular/FeatureServer
- Layer: `KS_Cellular` (`esriGeometryPoint`)
- Owner: `KansasGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
