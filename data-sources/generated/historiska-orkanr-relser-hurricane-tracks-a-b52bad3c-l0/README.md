# Historiska orkanrörelser — Hurricane Tracks A

WorldWideView Rust data-source package for `arcgis.b52bad3cf39e.l0`.

ArcGIS FeatureServer layer 'Hurricane_Tracks_A' from 'Historiska orkanrörelser'. Använd detta kartlager för att visualisera stora och destruktiva tropiska cykloner som inträffade mellan 1842 och 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b52bad3cf39e4744bb5f1f991e5e598d
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/IBTrACS_ALL_list_v04r00_lines_1/FeatureServer
- Layer: `Hurricane_Tracks_A` (`esriGeometryPolyline`)
- Owner: `Esri-Sverige`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
