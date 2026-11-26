# Damage Tracks (Open Data) — Downburst Worst Damage Point

WorldWideView Rust data-source package for `arcgis.3c401a84ff86.l1`.

ArcGIS FeatureServer layer 'Downburst Worst Damage Point' from 'Damage Tracks (Open Data)'. This feature layer contains centrelines, including start and end points, and worst points of damage for tornado events, and extents of damage and worst points of damage for downburst events.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c401a84ff864d42adcb1ec6fcc79698
- Service: https://services.arcgis.com/rGKxabTU9mcXMw7k/arcgis/rest/services/Damage_Locations_(Open_Data)/FeatureServer
- Layer: `Downburst Worst Damage Point` (`esriGeometryPoint`)
- Owner: `ajaffe22_eng`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
