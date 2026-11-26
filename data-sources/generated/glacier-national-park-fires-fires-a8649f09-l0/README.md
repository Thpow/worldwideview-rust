# Glacier National Park Fires

WorldWideView Rust data-source package for `arcgis.a8649f090453.l0`.

ArcGIS FeatureServer layer 'Fires' from 'Glacier National Park Fires'. Perimeter definition of the Reynolds Creek and Thompson fires in Glacier National Park during the summer of August 2015. Perimeters defined by difference in Normalized Burn Ratio.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a8649f0904534a6a927573d191bc164c
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/Glacier_National_Park_Fires/FeatureServer
- Layer: `Fires` (`esriGeometryPolygon`)
- Owner: `Esri_Tutorials`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
