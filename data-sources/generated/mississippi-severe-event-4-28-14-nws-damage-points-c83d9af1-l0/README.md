# Mississippi Severe Event 4-28-14 — NWS Damage Points

WorldWideView Rust data-source package for `arcgis.c83d9af113f1.l0`.

ArcGIS FeatureServer layer 'NWS Damage Points' from 'Mississippi Severe Event 4-28-14'. Map showing NWS Damage Points and NWS Tornado Tracks

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c83d9af113f14b0c9bf4b2b39b34a3c4
- Service: https://services1.arcgis.com/fI7ToVSY6ywRM8Si/arcgis/rest/services/Mississippi_Severe_Event_4_28_14/FeatureServer
- Layer: `NWS Damage Points` (`esriGeometryPoint`)
- Owner: `pwhite@mema.ms.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
