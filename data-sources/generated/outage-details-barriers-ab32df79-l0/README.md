# Outage Details — Barriers (GeoEvent Admin)

WorldWideView Rust data-source package for `arcgis.ab32df79f63c.l0`.

ArcGIS FeatureServer layer 'Barriers' from 'Outage Details'. Enables water utilities to share outage information with their staff and customers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab32df79f63c4eae917801acdc296804
- Service: https://services.arcgis.com/TqJ7PEWOkpXDd9OR/arcgis/rest/services/Outage_Details/FeatureServer
- Layer: `Barriers` (`esriGeometryPoint`)
- Owner: `GeoEvent_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
