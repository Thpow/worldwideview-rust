# Utah Transmission Lines

WorldWideView Rust data-source package for `arcgis.54947e2cd86f.l0`.

ArcGIS FeatureServer layer 'TransmissionLines' from 'Utah Transmission Lines'. Transmission Lines

- ArcGIS item: https://www.arcgis.com/home/item.html?id=54947e2cd86f41b6a46f043b8894ec8a
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/arcgis/rest/services/TransmissionLines/FeatureServer
- Layer: `TransmissionLines` (`esriGeometryPolyline`)
- Owner: `UtahAGRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
