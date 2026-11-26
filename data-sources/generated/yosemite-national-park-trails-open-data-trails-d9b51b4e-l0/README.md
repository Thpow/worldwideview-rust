# Yosemite National Park - Trails - Open Data — Trails

WorldWideView Rust data-source package for `arcgis.d9b51b4e011d.l0`.

ArcGIS FeatureServer layer 'Trails' from 'Yosemite National Park - Trails - Open Data'. These data depict Trail Segment Centerlines and attributes for trails that are managed and maintained by Yosemite National Park. These data may include Trail Bridges and Trail Tunnels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d9b51b4e011d4ebda836ce3a356b9b8d
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/YOSE_Trails/FeatureServer
- Layer: `Trails` (`esriGeometryPolyline`)
- Owner: `YOSE_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
