# Tectonic Plates — Plate Boundaries (sappleton Education)

WorldWideView Rust data-source package for `arcgis.aa398a617bff.l0`.

ArcGIS FeatureServer layer 'Plate Boundaries' from 'Tectonic Plates'. Earth's lithosphere is composed of plates floating on the mantle. The motion of these plates causes earthquakes, volcanoes, and events such as mountain-building or trench formation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aa398a617bff4e8f90ed8371d47f30b5
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Tectonic_Plates_and_Boundaries/FeatureServer
- Layer: `Plate Boundaries` (`esriGeometryPolyline`)
- Owner: `sappleton_Education`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
