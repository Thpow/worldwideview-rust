# SAR YTC — Vagabond Airfield

WorldWideView Rust data-source package for `arcgis.0511e584c806.l0`.

ArcGIS FeatureServer layer 'Vagabond_Airfield' from 'SAR YTC'. Flight radius rings for SAR missions originating from YTC Vagabond field

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0511e584c80646fe943e680199ed2d24
- Service: https://services7.arcgis.com/vUVXhXafpruJFs3l/arcgis/rest/services/SAR_YTC/FeatureServer
- Layer: `Vagabond_Airfield` (`esriGeometryPoint`)
- Owner: `waseocgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
