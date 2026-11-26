# AK Fire Management Options: Fire_Management_Options

WorldWideView Rust data-source package for `arcgis.40bac1917306.l0`.

ArcGIS FeatureServer layer 'Fire_Management_Options' from 'AK Fire Management Options'. Fire management options in Alaska. Fire suppression organizations use the fire management options to determine initial attack priorities and suppression tactics. The highest priority for suppression response is given to fires occurring in or threatening a "critical" area, followed in order of priority by "full", "modified", and "limited".

- ArcGIS item: https://www.arcgis.com/home/item.html?id=40bac19173064e52a947d0197bf4c9ff
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/AK_Fire_Management_Options/FeatureServer
- Layer: `Fire_Management_Options` (`esriGeometryPolygon`)
- Owner: `USWFS_AK_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
