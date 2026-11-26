# Cases 4 — Boundaries

WorldWideView Rust data-source package for `arcgis.ccf066f0e2f6.l0`.

ArcGIS FeatureServer layer 'Boundaries' from 'Cases_4'. A feature layer used to store the number of COVID-19 cases.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ccf066f0e2f644f6801a2e0fbb5bb015
- Service: https://services2.arcgis.com/I9nxaBNNOyopX343/arcgis/rest/services/Cases_4/FeatureServer
- Layer: `Boundaries` (`esriGeometryPolygon`)
- Owner: `MCGIS_mappingmonroe`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
