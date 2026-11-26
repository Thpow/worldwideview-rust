# Common Points of Interest for King County — Common Points of Interest

WorldWideView Rust data-source package for `arcgis.09dbc593cd95.l0`.

ArcGIS FeatureServer layer 'Common Points of Interest' from 'Common Points of Interest for King County'. Location and description of various points of common interest. Includes abbreviation of name for labeling purposes, and cross-reference to King County address database, ADDRESS_POINT.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=09dbc593cd9540f9ba6f564e7e0ad3bb
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/COMMON_INTEREST_POINT_731/FeatureServer
- Layer: `Common Points of Interest` (`esriGeometryPoint`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
