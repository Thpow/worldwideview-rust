# Historical Tropical Cyclones - HMP 2024 — Significant Tropical Cyclones

WorldWideView Rust data-source package for `arcgis.dc9e249aceb0.l3`.

ArcGIS FeatureServer layer 'Significant Tropical Cyclones' from 'Historical Tropical Cyclones - HMP 2024'. Historical tropical cyclones from 1856 to 2021 that have either passed within 100 miles of New York City or had a significant impact on the city.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dc9e249aceb04a2c9822515cad4e0430
- Service: https://services1.arcgis.com/8cuieNI8NbqQZQVJ/arcgis/rest/services/Historical_Tropical_Cyclones/FeatureServer
- Layer: `Significant Tropical Cyclones` (`esriGeometryPolyline`)
- Owner: `nycem_adminpub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
