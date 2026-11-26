# Capped Districts Erased

WorldWideView Rust data-source package for `arcgis.835619e99f3e.l9`.

ArcGIS FeatureServer layer 'CappedDistricts_Erased' from 'CappedDistricts_Erased'. Tobacco Retailer Density Caps for each planning district included in the tobacco retailing regulations. This part of the regulation prohibits new tobacco retailer permits in capped planning districts. Capped districts refer to districts where there are 1 or more retailer(s) per 1,000 people present using daytime population estimates. For more infor

- ArcGIS item: https://www.arcgis.com/home/item.html?id=835619e99f3e44e4aafcbd9da5ce4d51
- Service: https://services.arcgis.com/fLeGjb7u4uXqeF9q/arcgis/rest/services/CappedDistricts_Erased/FeatureServer
- Layer: `CappedDistricts_Erased` (`esriGeometryPolygon`)
- Owner: `Jasmine.Jones@phila.gov_phl`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
