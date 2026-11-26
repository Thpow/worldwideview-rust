# Plover — Wildifres

WorldWideView Rust data-source package for `arcgis.24e9dd6c984a.l33`.

ArcGIS FeatureServer layer 'Wildifres' from 'Plover v23'. a

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24e9dd6c984a477fad5bcaa1f3ecea95
- Service: https://services4.arcgis.com/m6uZU56hWTPbeJLm/arcgis/rest/services/Plover_v23/FeatureServer
- Layer: `Wildifres` (`esriGeometryPolygon`)
- Owner: `frankdelucia_nhhsgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
