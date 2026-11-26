# Historical Hurricane Tracks — Hurricane Tracks A

WorldWideView Rust data-source package for `arcgis.d053e72aabfd.l0`.

ArcGIS FeatureServer layer 'Hurricane_Tracks_A' from 'Historical Hurricane Tracks'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays global hurricane tracks from 1842-2026. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d053e72aabfd4c5ab4139c3829c1e11c
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/IBTrACS_ALL_list_v04r00_lines_1/FeatureServer
- Layer: `Hurricane_Tracks_A` (`esriGeometryPolyline`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
