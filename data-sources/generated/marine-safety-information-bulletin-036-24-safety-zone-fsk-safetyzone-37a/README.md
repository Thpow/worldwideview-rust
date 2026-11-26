# Marine Safety Information Bulletin 036-24 - Safety ZONE — FSK SafetyZone

WorldWideView Rust data-source package for `arcgis.37a5a7d40df1.l0`.

ArcGIS FeatureServer layer 'FSK_SafetyZone' from 'MARINE SAFETY INFORMATION BULLETIN 036-24 - SAFETY ZONE'. March 26, 2024 - a safety zone is established for all navigable waters of the Chesapeake Bay within a 2000-yard radius of the Francis Scott Key Bridge. The 948-foot Singapore-flagged vessel DALI struck the Francis Scott Key Bridge on March 26, 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37a5a7d40df143c8887a9c79bee8611e
- Service: https://services9.arcgis.com/Fr5UUTVwNRJlXAkf/arcgis/rest/services/FSK_SafetyZone/FeatureServer
- Layer: `FSK_SafetyZone` (`esriGeometryPolygon`)
- Owner: `Ian.S.Hanna_uscoastguard`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
