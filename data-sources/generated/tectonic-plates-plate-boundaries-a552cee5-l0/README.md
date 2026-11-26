# Tectonic Plates — Plate Boundaries

WorldWideView Rust data-source package for `arcgis.a552cee5c09b.l0`.

ArcGIS FeatureServer layer 'Plate Boundaries' from 'Tectonic Plates'. The Earth’s lithosphere comprises a series of oceanic and continental plates that float on the mantle. The movement of these plates shapes Earth's landscape.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a552cee5c09b4a8cb4b8c6cce90c4e14
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Tectonic_Plates_and_Boundaries/FeatureServer
- Layer: `Plate Boundaries` (`esriGeometryPolyline`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
