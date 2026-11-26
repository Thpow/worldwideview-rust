# ViewLayer high poverty tracts WIOA

WorldWideView Rust data-source package for `arcgis.8c05537f498a.l0`.

ArcGIS FeatureServer layer 'high_poverty_tracts_WIOA' from 'ViewLayer_high_poverty_tracts_WIOA'. High Poverty Census Tracts at least poverty rate of 25%, Date is from 2012-2016 American Community Survey 5-Year Estimates

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8c05537f498a4a7d804753ba19921c76
- Service: https://services7.arcgis.com/SEKZuPu27jfvDQ5b/arcgis/rest/services/ViewLayer_high_poverty_tracts_WIOA/FeatureServer
- Layer: `high_poverty_tracts_WIOA` (`esriGeometryPolygon`)
- Owner: `rasandoval`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
