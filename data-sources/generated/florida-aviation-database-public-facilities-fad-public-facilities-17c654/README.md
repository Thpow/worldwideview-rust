# Florida Aviation Database Public Facilities — FAD Public Facilities

WorldWideView Rust data-source package for `arcgis.17c6544ad161.l0`.

ArcGIS FeatureServer layer 'FAD_Public_Facilities' from 'Florida Aviation Database Public Facilities'. This feature layer displays Florida Aviation Database (FAD) Public Airport Facilities across Florida.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=17c6544ad1614953bd528cf313ded847
- Service: https://services1.arcgis.com/O1JpcwDW8sjYuddV/arcgis/rest/services/FAD_Public_Facilities/FeatureServer
- Layer: `FAD_Public_Facilities` (`esriGeometryPoint`)
- Owner: `james.krolick@dot.state.fl.us_fdot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
