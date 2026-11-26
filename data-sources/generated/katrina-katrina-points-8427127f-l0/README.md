# Katrina — Katrina points

WorldWideView Rust data-source package for `arcgis.8427127f0978.l0`.

ArcGIS FeatureServer layer 'Katrina points' from 'Katrina'. Hurricane Katrina is ranked as the 2nd most damaging storms when normalized.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8427127f0978464c9a7525a3c9611d31
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/Katrina/FeatureServer
- Layer: `Katrina points` (`esriGeometryPoint`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
