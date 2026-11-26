# Turkey Point Radii

WorldWideView Rust data-source package for `arcgis.d5c0d5aa9964.l0`.

ArcGIS FeatureServer layer 'TurkeyPointRadii' from 'Turkey Point Radii'. A polygon feature class of the 5 - 10 miles radius around Turkey Point Nuclear Power Plant. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5c0d5aa9964417999e1fd1b15692df5
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/TurkeyPointRadii_gdb/FeatureServer
- Layer: `TurkeyPointRadii` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
