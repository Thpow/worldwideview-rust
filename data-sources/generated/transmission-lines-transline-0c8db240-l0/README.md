# Transmission Lines — Transline

WorldWideView Rust data-source package for `arcgis.0c8db240553f.l0`.

ArcGIS FeatureServer layer 'Transline' from 'Transmission Lines'. Transpower New Zealand transmission lines by voltage and type.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c8db240553f47b5844bdc2eb1146b9b
- Service: https://services3.arcgis.com/AkUq3zcWf7TVqyR9/arcgis/rest/services/TransmissionLines/FeatureServer
- Layer: `Transline` (`esriGeometryPolyline`)
- Owner: `Transpower_geospatial`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
