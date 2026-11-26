# Address Points: Address Points

WorldWideView Rust data-source package for `arcgis.df25d659a697.l0`.

ArcGIS FeatureServer layer 'Address Points' from 'Address Points'. Hosted Feature Service of Valley County Address Points. These data are updated continuously as addressing is created or modified. The Planning and Zoning department created addressing for Valley County while each municipality (Cascade, Donnelly, McCall) is responsible for addressing within their impact areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df25d659a6974e5e92bfa76c49f805a7
- Service: https://services6.arcgis.com/ikurHvtarxfN6u3u/arcgis/rest/services/Address_NonCollector/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `gis_valley_county_2016`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
