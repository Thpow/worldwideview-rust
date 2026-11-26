# Drought Conditions in PA — PaCounties

WorldWideView Rust data-source package for `arcgis.1b546348968d.l4`.

ArcGIS FeatureServer layer 'PaCounties' from 'Drought Conditions in PA_WFL1'. This map uses the number of nonconsecutive weeks of drought in Pennsylvania on a yearly basis, sorted within county boundaries. This data was collected from the U.S. Drought Monitor data download. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b546348968d437ead47ea23acc97d1e
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/Drought_Conditions_in_PA_WFL1/FeatureServer
- Layer: `PaCounties` (`esriGeometryPolygon`)
- Owner: `intern_ft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
