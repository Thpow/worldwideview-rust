# Public Lead Service Inventory — Lead Service

WorldWideView Rust data-source package for `arcgis.f87b677d647d.l0`.

ArcGIS FeatureServer layer 'Lead Service' from 'Public Lead Service Inventory'. A public inventory of lead service line records used to track confirmation, replacement planning, and property-linked water service information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f87b677d647d41639d2a8f17f5e40ce1
- Service: https://portal.naperville.il.us/arcgis/rest/services/Water/LeadService/FeatureServer
- Layer: `Lead Service` (`esriGeometryPolygon`)
- Owner: `wesztT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
