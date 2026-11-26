# Road Closures — Closed Roads

WorldWideView Rust data-source package for `arcgis.027668830143.l1`.

ArcGIS FeatureServer layer 'Closed_Roads' from 'Road Closures'. Road closures layer for the Public Safety Evacuations map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0276688301434b06805274cc632ffead
- Service: https://services6.arcgis.com/5lu7t3vWlyenZao4/arcgis/rest/services/Road_Closures/FeatureServer
- Layer: `Closed_Roads` (`esriGeometryPolyline`)
- Owner: `pcsoagoladmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
