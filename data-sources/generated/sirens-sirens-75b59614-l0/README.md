# Sirens

WorldWideView Rust data-source package for `arcgis.75b59614bfbc.l0`.

ArcGIS FeatureServer layer 'Sirens' from 'Sirens'. Emergency Sirens used to notify the public of dangerous weather or other local emergencies that require immediate public attention.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=75b59614bfbc436282bf7d6184096656
- Service: https://services1.arcgis.com/NqY8dnPSEdMJhuRw/arcgis/rest/services/Sirens/FeatureServer
- Layer: `Sirens` (`esriGeometryPoint`)
- Owner: `DublinOhio`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
