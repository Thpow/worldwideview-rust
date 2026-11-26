# LEDA DPI Map Layers — Place Names

WorldWideView Rust data-source package for `arcgis.4e75c1e28b6d.l50`.

ArcGIS FeatureServer layer 'Place Names' from 'LEDA DPI Map Layers'. Map layers that were used to create the LEDA Development Parcel Inventory (DPI) map set.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4e75c1e28b6d47ed90306f36fb7e47cc
- Service: https://services8.arcgis.com/TaX0xkzgvxdv4n56/arcgis/rest/services/LEDA_DPI_Map_Layers/FeatureServer
- Layer: `Place Names` (`esriGeometryPoint`)
- Owner: `lincolncountync`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
