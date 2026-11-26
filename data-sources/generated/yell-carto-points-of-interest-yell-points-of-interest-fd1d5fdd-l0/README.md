# YELL CARTO Points OF Interest — YELL Points of Interest

WorldWideView Rust data-source package for `arcgis.fd1d5fdd04b2.l0`.

ArcGIS FeatureServer layer 'YELL Points of Interest' from 'YELL CARTO POINTS OF INTEREST'. This point dataset was created to show the POI features in Yellowstone National Park. These data were created using a combination of GNSS Receivers and Digitization between 1990 and 2010.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd1d5fdd04b2491f856b42d697a486ca
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/YELL_POINTS_OF_INTEREST/FeatureServer
- Layer: `YELL Points of Interest` (`esriGeometryPoint`)
- Owner: `yell_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
