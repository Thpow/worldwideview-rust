# Marine Buoy

WorldWideView Rust data-source package for `arcgis.9520459a435b.l0`.

ArcGIS FeatureServer layer 'MarineBuoy' from 'Marine Buoy'. A point feature class that includes the mooring buoys that form part of the Miami-Dade County Mooring Buoy Program. In 2009, the Miami-Dade County Mooring Buoy Program launched. Its purpose was to establish a system of mooring buoys for recreational vessels to protect natural and artificial reefs from damage caused by boat anchors.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9520459a435b49d99a61013832d7aa85
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/MarineBuoy_gdb/FeatureServer
- Layer: `MarineBuoy` (`esriGeometryPoint`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
