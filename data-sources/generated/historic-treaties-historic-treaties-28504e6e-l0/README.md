# Historic treaties

WorldWideView Rust data-source package for `arcgis.28504e6e2b01.l0`.

ArcGIS FeatureServer layer 'Historic Treaties' from 'Historic treaties'. Boundaries of historic treaties as available on the Open Data portal.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=28504e6e2b0145f49e5400cde2fef184
- Service: https://data.sac-isc.gc.ca/geomatics/rest/services/Donnees_Ouvertes-Open_Data/Historic_Treaty_E/FeatureServer
- Layer: `Historic Treaties` (`esriGeometryPolygon`)
- Owner: `aandc_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
