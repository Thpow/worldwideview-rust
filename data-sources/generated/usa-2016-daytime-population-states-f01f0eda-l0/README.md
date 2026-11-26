# USA 2016 Daytime Population — States

WorldWideView Rust data-source package for `arcgis.f01f0eda7663.l0`.

ArcGIS FeatureServer layer 'States' from 'USA 2016 Daytime Population'. This layer shows the comparison of daytime and nighttime population in the USA in 2016, by states, counties, and census tracts. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f01f0eda766344e29f42031e7bfb7d04
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/USA_Daytime_Population_2016/FeatureServer
- Layer: `States` (`esriGeometryPolygon`)
- Owner: `lisa_berry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
