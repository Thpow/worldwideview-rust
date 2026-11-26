# LAINGpts — LAING pt

WorldWideView Rust data-source package for `arcgis.1b39bcb30ba6.l0`.

ArcGIS FeatureServer layer 'LAING_pt' from 'LAINGpts'. Locations used as examples for the launch of the John Laing Photographic Collection 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b39bcb30ba648bda05f690b9fcf7265
- Service: https://services1.arcgis.com/GKHFS1tjFvm1DyXI/arcgis/rest/services/LAINGpts/FeatureServer
- Layer: `LAING_pt` (`esriGeometryPoint`)
- Owner: `Admin_HistoricEngland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
