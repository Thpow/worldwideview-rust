# ICSAtlanta Area Analysis — School Locations

WorldWideView Rust data-source package for `arcgis.e1d37f4c10a7.l0`.

ArcGIS FeatureServer layer 'School Locations' from 'ICSAtlanta Area Analysis_WFL1'. This map shows different census data attributes between two time periods, 2010 and 2020. It shows the increase or decrease in these attributes, as well as the statistical significance of the data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e1d37f4c10a748b1950e25f560453036
- Service: https://services3.arcgis.com/o98K21Ga5N91Ugjw/arcgis/rest/services/ICSAtlanta_Area_Analysis_WFL1/FeatureServer
- Layer: `School Locations` (`esriGeometryPoint`)
- Owner: `bdurden4_ksugis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
