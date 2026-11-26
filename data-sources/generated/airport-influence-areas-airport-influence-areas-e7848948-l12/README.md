# Airport Influence Areas

WorldWideView Rust data-source package for `arcgis.e7848948ff91.l12`.

ArcGIS FeatureServer layer 'Airport_Influence_Areas' from 'Airport Influence Areas'. An Airport Influence Area (AIA) is the area around an airport that may be affected by airport operations. These operations can include noise, safety, overflight, and airspace protection factors.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e7848948ff9148009a76c7a5bcc74a4d
- Service: https://gis.countyofmerced.com/server/rest/services/Airport_Influence_Areas/FeatureServer
- Layer: `Airport_Influence_Areas` (`esriGeometryPolygon`)
- Owner: `margaret.creighton_mercedcounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
