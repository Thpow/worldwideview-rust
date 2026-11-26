# EVRR Airspaces — RIGA AOR sectors

WorldWideView Rust data-source package for `arcgis.e537387ce376.l0`.

ArcGIS FeatureServer layer 'RIGA AOR sectors' from 'EVRR_Airspaces'. NOTAM datas and airspaces

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e537387ce376420eb0c4837628d793d7
- Service: https://services.arcgis.com/k6qYKnqZtsY84sqK/arcgis/rest/services/EVRR_Airspaces/FeatureServer
- Layer: `RIGA AOR sectors` (`esriGeometryPolygon`)
- Owner: `GPetersons`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
