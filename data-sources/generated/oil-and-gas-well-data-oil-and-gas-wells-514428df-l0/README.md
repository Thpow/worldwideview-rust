# Oil and Gas Well Data — Oil and Gas Wells

WorldWideView Rust data-source package for `arcgis.514428df866b.l0`.

ArcGIS FeatureServer layer 'Oil and Gas Wells' from 'Oil and Gas Well Data'. This data layer shows oil and gas wells in Kansas. The data is for use by citizens and companies interested in the oil and gas resources of the state. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=514428df866b46c893b6834ff0bf303d
- Service: https://services2.arcgis.com/ZOdjAzAQ2B0f85zi/arcgis/rest/services/Oil_and_Gas_Wells_Download/FeatureServer
- Layer: `Oil and Gas Wells` (`esriGeometryPoint`)
- Owner: `KS_Geological_Survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
