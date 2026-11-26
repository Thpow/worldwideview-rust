# EV Chargers (Read-Only) — Chargepoints

WorldWideView Rust data-source package for `arcgis.25183bc6b6d0.l25`.

ArcGIS FeatureServer layer 'Chargepoints' from 'EV Chargers (Read-Only)'. Hosted view of electric vehicle charging stations on URI's campus.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25183bc6b6d0434ca15d7091f92e79aa
- Service: https://gis.uri.edu/arcgis/rest/services/Hosted/ChargePoints_Public/FeatureServer
- Layer: `Chargepoints` (`esriGeometryPoint`)
- Owner: `mshanaghan@uri.edu_uriadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
