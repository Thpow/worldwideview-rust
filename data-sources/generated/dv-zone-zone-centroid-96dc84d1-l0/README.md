# DV Zone — Zone Centroid

WorldWideView Rust data-source package for `arcgis.96dc84d14475.l0`.

ArcGIS FeatureServer layer 'Zone_Centroid' from 'DV_Zone'. Zones inside cities used in mapping of Domestic Violence

- ArcGIS item: https://www.arcgis.com/home/item.html?id=96dc84d144754db59c00bb99c5e8c01e
- Service: https://services5.arcgis.com/qefe3CGaSKnteGG1/arcgis/rest/services/DV_Zone/FeatureServer
- Layer: `Zone_Centroid` (`esriGeometryPoint`)
- Owner: `mlandivar_geocentro`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
