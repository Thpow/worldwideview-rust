# NapaCo Primary Evac Centers [Public] — Shelter Geocode

WorldWideView Rust data-source package for `arcgis.7428f9ceed03.l0`.

ArcGIS FeatureServer layer 'ShelterGeocode' from 'NapaCo_PrimaryEvacCenters [Public]'. Public view of evacuation centers provided by Napa County EOC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7428f9ceed0349f7a17abc7929f507e9
- Service: https://services1.arcgis.com/Ko5rxt00spOfjMqj/arcgis/rest/services/NapaCo_PrimaryEvacCenters_[Public]/FeatureServer
- Layer: `ShelterGeocode` (`esriGeometryPoint`)
- Owner: `EOC_MGMT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
