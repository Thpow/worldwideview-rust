# drought news

WorldWideView Rust data-source package for `arcgis.99af66ac894e.l2`.

ArcGIS FeatureServer layer 'drought_news' from 'drought_news'. Media Drought Index (MDI) in-state drought news, 2019-present. National Drought Mitigation Center (NDMC), University of Nebraska. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=99af66ac894e40a3878a5885d4f72800
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/drought_news/FeatureServer
- Layer: `drought_news` (`esriGeometryPoint`)
- Owner: `SurveyPublisher-NDMC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
