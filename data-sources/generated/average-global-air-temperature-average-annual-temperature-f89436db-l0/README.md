# Average Global Air Temperature — Average Annual Temperature

WorldWideView Rust data-source package for `arcgis.f89436db1938.l0`.

ArcGIS FeatureServer layer 'Average Annual Temperature' from 'Average Global Air Temperature'. This layer shows Earth's mean surface air temperature averaged from 1981-2010 using reanalysis data from Copernicus. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f89436db19384fee9bf131544588476d
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Average_Annual_Temperature/FeatureServer
- Layer: `Average Annual Temperature` (`esriGeometryPolygon`)
- Owner: `dpisut_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
