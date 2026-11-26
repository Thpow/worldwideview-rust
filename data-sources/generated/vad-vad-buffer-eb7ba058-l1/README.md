# VAD — VAD Buffer

WorldWideView Rust data-source package for `arcgis.eb7ba0580b39.l1`.

ArcGIS FeatureServer layer 'VAD Buffer' from 'VAD'. Land parcels containing farmland in Jackson County, NC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eb7ba0580b394c8382656459cc07b7d3
- Service: https://gis.jacksonnc.org/jcgis/rest/services/GIS/Voluntary_Agriculture_District/FeatureServer
- Layer: `VAD Buffer` (`esriGeometryPolygon`)
- Owner: `jackson_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
