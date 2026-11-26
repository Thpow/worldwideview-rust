# UK DBS Windfarm Public Map Onshore — Onshore Development Area

WorldWideView Rust data-source package for `arcgis.e3ebe7e00528.l0`.

ArcGIS FeatureServer layer 'Onshore Development Area' from 'UK DBS WINDFARM Public Map Onshore'. This is a service for onshore related layers shown on the Dogger Bank South (DBS) Offshore Wind Farms Public Map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3ebe7e005284863b58e03c39fd00e0b
- Service: https://services-eu1.arcgis.com/tXtcxBGGxcQ2Zesk/arcgis/rest/services/UK_DBS_WINDFARM_Public_Map_Onshore/FeatureServer
- Layer: `Onshore Development Area` (`esriGeometryPolygon`)
- Owner: `gis_portal_support`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
