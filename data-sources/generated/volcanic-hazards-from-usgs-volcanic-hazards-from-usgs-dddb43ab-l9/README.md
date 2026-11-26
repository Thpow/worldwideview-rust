# Volcanic Hazards from USGS

WorldWideView Rust data-source package for `arcgis.dddb43ab6e38.l9`.

ArcGIS FeatureServer layer 'Volcanic Hazards from USGS' from 'Volcanic Hazards from USGS'. The purpose of this compilation is to provide information on volcanic hazards in Washington State.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dddb43ab6e384fe9adc2e29130f99ad8
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Volcanic_Hazards_from_USGS/FeatureServer
- Layer: `Volcanic Hazards from USGS` (`esriGeometryPolygon`)
- Owner: `OEM_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
