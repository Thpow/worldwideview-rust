# Pymatuning Research Facility — Generator

WorldWideView Rust data-source package for `arcgis.213ec1ffa8c3.l36`.

ArcGIS FeatureServer layer 'Generator' from 'Pymatuning Research Facility_WFL1'. Map for Pymatuning Lab of Ecology (3 Sites) - Sanctuary Lake - Housing Site - Donald S. Wood Field Lab Included layers: - Buildings - Parking - Roads - Cambria County Imagery PEMA 2022

- ArcGIS item: https://www.arcgis.com/home/item.html?id=213ec1ffa8c34e37b1d26531101bb19d
- Service: https://services8.arcgis.com/IYI1J6HIhRjn7ZUj/arcgis/rest/services/Pymatuning_Research_Facility_WFL1/FeatureServer
- Layer: `Generator` (`esriGeometryPoint`)
- Owner: `sar356_Pitt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
