# Vegetation Burn Severity Fire Perimeters

WorldWideView Rust data-source package for `arcgis.0bcaaed750f8.l1151`.

ArcGIS FeatureServer layer 'VegetationBurnSeverity_FirePerimeters' from 'Burn Severity Fire Perimeters (2015-2024) Public View'. This public view data is a subsect of the firep23_1 feature service for fires or fires that were a part of complexes over 1,000 acres from 2015 to 2023. Fires or fires that were a part of complexes over 1,000 acres from 2024 and 2025 in the firep24_1 dataset were appended on November 26, 2025. It was created to generate burn severity data on Google

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0bcaaed750f84bb88e27ce78f4854ddb
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/Burn_Severity_Fire_Perimeters_(2015_2023)_Public_View/FeatureServer
- Layer: `VegetationBurnSeverity_FirePerimeters` (`esriGeometryPolygon`)
- Owner: `egis.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
