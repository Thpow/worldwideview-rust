# SnowRoutes public — SnowRoutes

WorldWideView Rust data-source package for `arcgis.c7fc02ef2c1f.l0`.

ArcGIS FeatureServer layer 'SnowRoutes' from 'SnowRoutes_public'. A feature layer view used by the public to view snow routes information and route status updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c7fc02ef2c1f474d910794cb70f1f6ec
- Service: https://services7.arcgis.com/A03QrhyHnDaUmK0W/arcgis/rest/services/SnowRoutes_public_2fe25e826b3b49f496584ff4f32b2f59/FeatureServer
- Layer: `SnowRoutes` (`esriGeometryPolyline`)
- Owner: `dss_velocity`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
