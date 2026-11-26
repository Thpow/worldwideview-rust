# IT HDF — sites

WorldWideView Rust data-source package for `arcgis.919e64a0b023.l6`.

ArcGIS FeatureServer layer 'sites' from 'IT_HDF'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=919e64a0b02345109a6697d69c5cc386
- Service: https://services6.arcgis.com/GchPt65iKnkhPRYZ/arcgis/rest/services/IT_HDF/FeatureServer
- Layer: `sites` (`esriGeometryPoint`)
- Owner: `matthieu.andre`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
