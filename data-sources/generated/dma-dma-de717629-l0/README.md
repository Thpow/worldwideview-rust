# DMA

WorldWideView Rust data-source package for `arcgis.de717629bc65.l0`.

ArcGIS FeatureServer layer 'DMA' from 'DMA'. DMA outlines with Market information

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de717629bc654aec83721196f7a2b89c
- Service: https://services5.arcgis.com/We1FxE29n0KC8Q8b/arcgis/rest/services/DMA/FeatureServer
- Layer: `DMA` (`esriGeometryPolygon`)
- Owner: `CS_Data_Systems_Team`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
