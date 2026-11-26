# Loch Lomond Readvance

WorldWideView Rust data-source package for `arcgis.7a27d1101aa2.l0`.

ArcGIS FeatureServer layer 'Loch_Lomond_Readvance' from 'Loch Lomond Readvance'. This dataset shows the extent of a short readvance at the end of the last ice age - first evidence for which was found around the Loch Lomond area - hence the name.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a27d1101aa2492796503c70908d5a5f
- Service: https://services.arcgis.com/XSeYKQzfXnEgju9o/arcgis/rest/services/Loch_Lomond_Readvance/FeatureServer
- Layer: `Loch_Lomond_Readvance` (`esriGeometryPolyline`)
- Owner: `Katie_Education`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
