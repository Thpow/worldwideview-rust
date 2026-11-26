# Priority habitats of Cape Cod from MassGIS — Anadromous Fish Presence

WorldWideView Rust data-source package for `arcgis.4995c08bc60c.l14`.

ArcGIS FeatureServer layer 'Anadromous Fish Presence' from 'Priority habitats of Cape Cod from MassGIS'. Feature layers are symbolized for display in the Critical Habitats Atlas. They were downloaded from MassGIS, added to map document, symbolized in accordance with the MORIS/OLIVER displays.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4995c08bc60c461baaf3779e40e3896e
- Service: https://services.arcgis.com/HeiWxRQNLtkQbSSQ/arcgis/rest/services/MassGIS/FeatureServer
- Layer: `Anadromous Fish Presence` (`esriGeometryMultipoint`)
- Owner: `jmora_APCC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
