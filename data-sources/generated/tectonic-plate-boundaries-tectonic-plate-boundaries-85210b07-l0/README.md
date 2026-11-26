# Tectonic_Plate_Boundaries: Tectonic plate boundaries

WorldWideView Rust data-source package for `arcgis.85210b078256.l0`.

ArcGIS FeatureServer layer 'Tectonic plate boundaries' from 'Tectonic_Plate_Boundaries'. Boundaries of earth's tectonic plates. Includes an attribute for the boundary type.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85210b078256486d9d9213dac8fb93f4
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Tectonic_Plate_Boundaries/FeatureServer
- Layer: `Tectonic plate boundaries` (`esriGeometryPolyline`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
