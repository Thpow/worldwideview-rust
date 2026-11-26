# Douglas EvacZones 2023 — Douglas EvacZones

WorldWideView Rust data-source package for `arcgis.d9353a684a16.l0`.

ArcGIS FeatureServer layer 'Douglas_EvacZones' from 'Douglas_EvacZones_2023'. Council storm tide evacuation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d9353a684a16477eba9dad78a2cb04fb
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/Douglas_EvacZones_2023/FeatureServer
- Layer: `Douglas_EvacZones` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
