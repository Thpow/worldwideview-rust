# Bermuda's Protected Areas — Coral Reef Preserves

WorldWideView Rust data-source package for `arcgis.08cf4434252c.l0`.

ArcGIS FeatureServer layer 'Coral_Reef_Preserves' from 'Bermuda's Protected Areas'. This hosted feature layer contains data on Bermuda's protected areas. These are both marine protected areas and terrestrial conservation areas. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=08cf4434252c431fac3ec8e888daef91
- Service: https://services5.arcgis.com/YFNj7IqppWGZsn5o/arcgis/rest/services/Protected_Areas/FeatureServer
- Layer: `Coral_Reef_Preserves` (`esriGeometryPolygon`)
- Owner: `dmdickinson_BDAGOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
