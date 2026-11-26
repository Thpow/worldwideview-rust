# London rail network — Stations

WorldWideView Rust data-source package for `arcgis.44cc8b3bb266.l0`.

ArcGIS FeatureServer layer 'Stations' from 'London rail network'. Underground, overground and national rail stations and lines (where on the surface) from OS Opendata.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44cc8b3bb2664186b35c893c3b2fb898
- Service: https://services.arcgis.com/XSeYKQzfXnEgju9o/arcgis/rest/services/London_rail_network/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `EsriUK_EducationTeam`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
