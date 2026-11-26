# Tribal Connecting Lines 2022 — Nearest Features

WorldWideView Rust data-source package for `arcgis.6927d09927b5.l0`.

ArcGIS FeatureServer layer 'Nearest Features' from 'Tribal Connecting Lines 2022'. Feature layer displaying the less than 50 mile connecting lines between power plants and American Indian Reservations. The information is displayed in the Power Plants and Neighboring Communities mapping application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6927d09927b547869789e4d730bc2e21
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Nearest_PPNC2022_Tribal_Plant_List_to_tribal___American_Indian_Reservations/FeatureServer
- Layer: `Nearest Features` (`esriGeometryPoint`)
- Owner: `tjohns03_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
