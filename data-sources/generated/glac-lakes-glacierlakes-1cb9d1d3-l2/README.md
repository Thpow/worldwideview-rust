# GLAC Lakes — Glacier Lakes

WorldWideView Rust data-source package for `arcgis.1cb9d1d3cbba.l2`.

ArcGIS FeatureServer layer 'GlacierLakes' from 'GLAC Lakes'. Feature layer displaying the lakes within Glacier National Park.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1cb9d1d3cbba4861b054896b00d4700d
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/GlacierLakes/FeatureServer
- Layer: `GlacierLakes` (`esriGeometryPolygon`)
- Owner: `JBelt@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
