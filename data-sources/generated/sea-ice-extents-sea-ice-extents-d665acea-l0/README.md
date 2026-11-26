# Sea Ice Extents

WorldWideView Rust data-source package for `arcgis.d665acea0f71.l0`.

ArcGIS FeatureServer layer 'Sea_Ice_Extents' from 'Sea Ice Extents'. This layer from the NGA's Sea Ice Index shows sea ice extent by month from 1978-2015.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d665acea0f714af18743e23adf97e1db
- Service: https://services2.arcgis.com/tJVbdHdHy8Vhg5kh/arcgis/rest/services/Sea_Ice_Extents/FeatureServer
- Layer: `Sea_Ice_Extents` (`esriGeometryPolygon`)
- Owner: `askalick@macalester.edu_MacGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
