# Mooring Buoy Polygon — MooringBuoy poly

WorldWideView Rust data-source package for `arcgis.f81311a55985.l0`.

ArcGIS FeatureServer layer 'MooringBuoy_poly' from 'Mooring Buoy Polygon'. A polygon feature class that includes mooring buoy locations represented by a polygon. Each site forms part of the Miami-Dade County Mooring Buoy Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f81311a559854599bdeb5b288df18215
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/MooringBuoypoly_gdb/FeatureServer
- Layer: `MooringBuoy_poly` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
