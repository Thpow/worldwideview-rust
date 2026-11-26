# Situational Awareness — Hospital

WorldWideView Rust data-source package for `arcgis.6657dfee97d1.l0`.

ArcGIS FeatureServer layer 'Hospital' from 'Situational Awareness'. Situational Awareness data and symbology.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6657dfee97d14624bb1e250948532f2b
- Service: https://services6.arcgis.com/NOS68nRymSXYpPkz/arcgis/rest/services/SituationalAwareness/FeatureServer
- Layer: `Hospital` (`esriGeometryPoint`)
- Owner: `IowaHSEMD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
