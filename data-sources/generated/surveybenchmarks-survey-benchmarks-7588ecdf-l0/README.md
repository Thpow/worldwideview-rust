# Survey Benchmarks

WorldWideView Rust data-source package for `arcgis.7588ecdf064b.l0`.

ArcGIS FeatureServer layer 'Survey Benchmarks' from 'SurveyBenchmarks'. NGS survey benchmarks for St. Johns County Florida NGS supports surveyors and others with high-accuracy Global Navigation Satellite System (GNSS) data, ground control marks, models and tools, guidelines and tutorials.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7588ecdf064b40639a89e254f5f06dad
- Service: https://services.arcgis.com/2HXAtOKdBRSMj8is/arcgis/rest/services/SurveyBenchmarks/FeatureServer
- Layer: `Survey Benchmarks` (`esriGeometryPoint`)
- Owner: `CityofStAugustine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
