# US-Mexico Border

WorldWideView Rust data-source package for `arcgis.b8bf2f9d635a.l0`.

ArcGIS FeatureServer layer 'US_Mexico_Border' from 'US-Mexico Border'. Feature layer created to display the entire US-Mexico border boundary.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8bf2f9d635a461b91ed291901fbf0bf
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/US_Mexico_Border/FeatureServer
- Layer: `US_Mexico_Border` (`esriGeometryPolyline`)
- Owner: `msisnero_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
