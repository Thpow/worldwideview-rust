# 2025 Stormwater Flood Map — Address Points

WorldWideView Rust data-source package for `arcgis.5c520a3ee6c8.l0`.

ArcGIS FeatureServer layer 'Address Points' from '2025 Stormwater Flood Map'. Mapping of the area affected by flooding from the Council's drainage systems, in a 1 in 100 year (1% AEP) rainfall event. Including the properties that are affected by this flood risk (based on data from Vicmap at 30 July 2025).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c520a3ee6c84164bc7b45ae448767be
- Service: https://services6.arcgis.com/8L5sOwfzTAvcvQur/arcgis/rest/services/2025_Stormwater_Flood_Risk_Mapping_WFL1/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `RSisterson@merri_bek.vic.gov.au`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
