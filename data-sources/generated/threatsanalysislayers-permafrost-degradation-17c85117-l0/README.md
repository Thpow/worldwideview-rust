# Threats Analysis Layers — permafrost degradation

WorldWideView Rust data-source package for `arcgis.17c85117b997.l0`.

ArcGIS FeatureServer layer 'permafrost degradation' from 'ThreatsAnalysisLayers'. Eleven of thirteen climate threat layers generated from National Audubon Society's Survival by Degrees climate report, plus cumulative threats layer. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=17c85117b997473e94ab94aa3084dedf
- Service: https://services1.arcgis.com/lDFzr3JyGEn5Eymu/arcgis/rest/services/ThreatsAnalysisLayers/FeatureServer
- Layer: `permafrost degradation` (`esriGeometryPolygon`)
- Owner: `elmorev_audubon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
