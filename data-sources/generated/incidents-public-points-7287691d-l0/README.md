# Incidents public — Points

WorldWideView Rust data-source package for `arcgis.7287691dda79.l0`.

ArcGIS FeatureServer layer 'Points' from 'Incidents_public'. A feature layer used to share emergency incident locations and related information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7287691dda794101b666a1814891084a
- Service: https://services2.arcgis.com/Rj8QhN9Wb2hxHgpN/arcgis/rest/services/Incidents_public_913eb0fb75d849f5aceff5fe6ffcf4bd/FeatureServer
- Layer: `Points` (`esriGeometryPoint`)
- Owner: `ericqueller`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
