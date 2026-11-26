# Wards (bjordanjcnj)

WorldWideView Rust data-source package for `arcgis.4a27b26b707b.l0`.

ArcGIS FeatureServer layer 'Wards' from 'Wards'. REQUIRED: A summary of the intentions with which the data set was developed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a27b26b707b4010a9109b539a029df9
- Service: https://services2.arcgis.com/UXbywc7dSkfgdPp4/arcgis/rest/services/Wards/FeatureServer
- Layer: `Wards` (`esriGeometryPolygon`)
- Owner: `bjordanjcnj`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
