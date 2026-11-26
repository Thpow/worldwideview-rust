# NCWRC Game Land Access — Camping Areas

WorldWideView Rust data-source package for `arcgis.3c94f5c562f3.l0`.

ArcGIS FeatureServer layer 'Camping Areas' from 'NCWRC Game Land Access'. Parking, camping areas, hunting blinds and public shooting ranges associated with NCWRC-managed Game Lands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c94f5c562f3400ba064a3779b567cd4
- Service: https://services1.arcgis.com/YfqBAUM5nWR3yhGP/arcgis/rest/services/Game_Land_Access/FeatureServer
- Layer: `Camping Areas` (`esriGeometryPoint`)
- Owner: `anna.stefanowicz@ncwildlife.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
