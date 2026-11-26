# Wind Turbine Data per County — Wind Farms County Data

WorldWideView Rust data-source package for `arcgis.6fbf7cadd41e.l0`.

ArcGIS FeatureServer layer 'Wind_Farms_County_Data' from 'Wind Turbine Data per County'. This dataset is based on the United States Wind Turbine Database (USWTDB) data for Michigan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6fbf7cadd41e42fc97ce03c38f052de7
- Service: https://services3.arcgis.com/943LBv9FP414WfDO/arcgis/rest/services/Wind_Farms_County_Data/FeatureServer
- Layer: `Wind_Farms_County_Data` (`esriGeometryPoint`)
- Owner: `powellm14@michigan.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
