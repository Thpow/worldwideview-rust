# Archive - EPZ 10-mile Municipal Extent — Enriched Layer

WorldWideView Rust data-source package for `arcgis.933b1792770e.l0`.

ArcGIS FeatureServer layer 'EnrichedLayer' from 'Archive - EPZ 10-mile Municipal Extent'. This layer represents the municipality boundary extent of municipalities that fall within 10 miles of a nuclear power plant Emergency Planning Zone (EPZ).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=933b1792770e4e308205afed45c273b1
- Service: https://services2.arcgis.com/xtuWQvb2YQnp0z3F/arcgis/rest/services/Nuclear_EPZ_Population/FeatureServer
- Layer: `EnrichedLayer` (`esriGeometryPolygon`)
- Owner: `pema_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
