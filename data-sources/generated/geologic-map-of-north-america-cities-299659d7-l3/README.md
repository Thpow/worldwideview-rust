# Geologic Map of North America — Cities

WorldWideView Rust data-source package for `arcgis.299659d7e6cf.l3`.

ArcGIS FeatureServer layer 'Cities' from 'Geologic Map of North America'. This map layer contains geologic unit boundaries for the area depicted in the Geologic Map of North America, published by the Geological Society of America in 2005 (Reed et. al, 2005). Digital data were compiled from source data at a scale of 1:5,000,000 and are not intended to be used at a larger (greater detail) scale. For more information, visit

- ArcGIS item: https://www.arcgis.com/home/item.html?id=299659d7e6cf4a069371aad36f646b67
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Geologic_Map_of_North_America/FeatureServer
- Layer: `Cities` (`esriGeometryPoint`)
- Owner: `jray@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
