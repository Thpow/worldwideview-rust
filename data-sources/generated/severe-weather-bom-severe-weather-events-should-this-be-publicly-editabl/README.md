# Severe Weather - BOM Severe Weather Events (should this be publicly editable?) — BOM Severe

WorldWideView Rust data-source package for `arcgis.3cf15447c85b.l0`.

ArcGIS FeatureServer layer 'BOM Severe Weather' from 'SEVERE WEATHER - BOM_Severe_Weather_Events (should this be publicly editable?)'. The Severe Storms Archive contains data relating to recorded Severe Thunderstorm and related events (1917-2017). This data is now directly accessible to the public at http://www.bom.gov.au/australia/stormarchive/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3cf15447c85b430588a89458f0532f59
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/BOM_Severe_Weather/FeatureServer
- Layer: `BOM Severe Weather` (`esriGeometryPoint`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
