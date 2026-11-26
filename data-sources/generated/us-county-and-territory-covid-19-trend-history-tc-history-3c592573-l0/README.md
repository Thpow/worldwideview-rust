# US County and Territory COVID-19 Trend History — TC History

WorldWideView Rust data-source package for `arcgis.3c5925734a9f.l0`.

ArcGIS FeatureServer layer 'TC_History' from 'US County and Territory COVID-19 Trend History'. Contains a trend change history as HTML snippet and weekly fields of new case counts. Updated every Tuesday based on data through the previous Sunday. Includes Puerto Rico, Guam, Northern Marianas, U.S. Virgin Islands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c5925734a9f451f93e0c3f0e8119167
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/US_County_and_Terr_COVID19_Trend_History/FeatureServer
- Layer: `TC_History` (`esriGeometryPolygon`)
- Owner: `cfrye_UO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
