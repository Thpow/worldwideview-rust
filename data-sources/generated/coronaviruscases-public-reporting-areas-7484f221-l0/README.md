# Coronavirus Cases public — Reporting Areas

WorldWideView Rust data-source package for `arcgis.7484f2216fb7.l0`.

ArcGIS FeatureServer layer 'Reporting Areas' from 'CoronavirusCases_public'. A feature layer view used in the Coronavirus Case Dashboard and Community Impact Dashboard to view all case information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7484f2216fb74d418b0a98e7cc73b28c
- Service: https://services3.arcgis.com/JmPiYilyU1x5zuxM/arcgis/rest/services/CoronavirusCases_public_dcb653e9f40b4a8ab780f1250beadf67/FeatureServer
- Layer: `Reporting Areas` (`esriGeometryPolygon`)
- Owner: `SiskiyouGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
