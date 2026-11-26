# SDG 14 - Fishing Effort at 10th Degree Resolution by MMSI, version 2.0 (Global Fishing Watch)

WorldWideView Rust data-source package for `arcgis.614efbfaf677.l0`.

ArcGIS FeatureServer layer 'mmsi_daily' from 'SDG 14 - Fishing Effort at 10th Degree Resolution by MMSI, version 2.0 (Global Fishing Watch)'. Global dataset of automatic identification system (AIS)-based fishing effort and vessel presence in 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=614efbfaf6774c86bb5357aef24ff3d2
- Service: https://services7.arcgis.com/IyvyFk20mB7Wpc95/arcgis/rest/services/SDG_14_Global_Fishing_Activity_1/FeatureServer
- Layer: `mmsi_daily` (`esriGeometryPoint`)
- Owner: `sdgs.today`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
