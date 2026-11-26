# Low Income Community Census Tracts - 2016-2020 ACS: Census Tracts

WorldWideView Rust data-source package for `arcgis.573b883f8fd1.l0`.

ArcGIS FeatureServer layer 'Census Tracts' from 'Low Income Community Census Tracts - 2016-2020 ACS'. This layer shows which tracts qualify as low income communities based on Code Section 45D(e). The layer contains data from the US Census Bureau at the Census Tract level pertaining to poverty and median family income. The data come from the American Community Survey (ACS) 2016-2020 5-year estimates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=573b883f8fd1487991a3136759b00d9c
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Low_Income_Tracts_ACS_2020/FeatureServer
- Layer: `Census Tracts` (`esriGeometryPolygon`)
- Owner: `lisa_berry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
