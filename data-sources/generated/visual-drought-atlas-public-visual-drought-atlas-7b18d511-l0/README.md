# Visual Drought Atlas Public — Visual Drought Atlas

WorldWideView Rust data-source package for `arcgis.7b18d511f877.l0`.

ArcGIS FeatureServer layer 'Visual_Drought_Atlas' from 'Visual Drought Atlas Public'. The Visual Drought Atlas is a way to compare the appearance of different landscapes over time, in dry, wet and normal years.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7b18d511f87740eab7e1143e86ed0efb
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/Visual_Drought_Atlas_Public/FeatureServer
- Layer: `Visual_Drought_Atlas` (`esriGeometryPoint`)
- Owner: `SurveyPublisher-NDMC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
