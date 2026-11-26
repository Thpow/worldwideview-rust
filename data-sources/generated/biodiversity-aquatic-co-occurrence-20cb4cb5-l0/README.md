# Biodiversity — Aquatic Co-occurrence

WorldWideView Rust data-source package for `arcgis.20cb4cb5660c.l0`.

ArcGIS FeatureServer layer 'Aquatic Co-occurrence' from 'Biodiversity'. Data layers from the Downeast Conservation Network resilience mapping study depicting conservation values for terrestrial, coastal and inland aquatic ecosystems for Washington and Hancock Counties in Maine.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=20cb4cb5660c410e804bc68a6359de21
- Service: https://services5.arcgis.com/qSt2aGzXtminsti6/arcgis/rest/services/Biodiversity/FeatureServer
- Layer: `Aquatic Co-occurrence` (`esriGeometryPolyline`)
- Owner: `ToraSCEC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
