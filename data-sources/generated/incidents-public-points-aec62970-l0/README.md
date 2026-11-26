# Incidents public — Points (Coconino County GIS)

WorldWideView Rust data-source package for `arcgis.aec629704bd3.l0`.

ArcGIS FeatureServer layer 'Points' from 'Incidents_public'. A feature layer used to share emergency incident locations and related information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aec629704bd34798948edb0016bf4069
- Service: https://services1.arcgis.com/Rlvx5g8pKeK13apH/arcgis/rest/services/Incidents_public_a0aae2df6349455db16fc3c1b54bb422/FeatureServer
- Layer: `Points` (`esriGeometryPoint`)
- Owner: `CoconinoCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
