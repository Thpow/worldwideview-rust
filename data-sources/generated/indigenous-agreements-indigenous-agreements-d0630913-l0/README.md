# Indigenous agreements

WorldWideView Rust data-source package for `arcgis.d0630913499a.l0`.

ArcGIS FeatureServer layer 'Indigenous agreements' from 'Indigenous agreements'. Boundaries of Indigenous agreements as available in the Open Data portal.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0630913499a40aa94e8938166f8bb81
- Service: https://data.sac-isc.gc.ca/geomatics/rest/services/Donnees_Ouvertes-Open_Data/Indigenous_Agreement_E/FeatureServer
- Layer: `Indigenous agreements` (`esriGeometryPolygon`)
- Owner: `aandc_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
