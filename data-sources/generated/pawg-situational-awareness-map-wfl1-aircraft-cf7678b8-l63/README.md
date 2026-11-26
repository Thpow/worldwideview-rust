# PAWG Situational Awareness Map — Aircraft

WorldWideView Rust data-source package for `arcgis.cf7678b8a17b.l63`.

ArcGIS FeatureServer layer 'Aircraft' from 'PAWG Situational Awareness Map_WFL1'. This map is a general purpose base map for Civil Air Patrol (CAP) Pennsylvania Wing (PAWG).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf7678b8a17b499e82260222bc0a1493
- Service: https://services9.arcgis.com/U0vgiXgwLpyQDfbW/arcgis/rest/services/PAWG_Situational_Awareness_Map_WFL1/FeatureServer
- Layer: `Aircraft` (`esriGeometryPoint`)
- Owner: `nhawley`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
