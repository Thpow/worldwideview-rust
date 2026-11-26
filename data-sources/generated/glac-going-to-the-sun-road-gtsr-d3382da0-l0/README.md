# GLAC Going to the Sun Road — gtsr

WorldWideView Rust data-source package for `arcgis.d3382da04366.l0`.

ArcGIS FeatureServer layer 'gtsr' from 'GLAC Going to the Sun Road'. Feature layer displayed the Going to the Sun Road in Glacier National Park. Also includes the park boundary. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d3382da043664e77a90aa015c92d1dcc
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/gtsr/FeatureServer
- Layer: `gtsr` (`esriGeometryPolyline`)
- Owner: `JBelt@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
