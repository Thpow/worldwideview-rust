# Exposure kaart — World Airports

WorldWideView Rust data-source package for `arcgis.e632d2e3661c.l0`.

ArcGIS FeatureServer layer 'World Airports' from 'Exposure kaart_WFL1'. Bevolkingsomvang en vliegvelden

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e632d2e3661c44c39986a83d66d9f321
- Service: https://services2.arcgis.com/rtefou6JFIxFvYTf/arcgis/rest/services/Exposure_kaart_WFL1/FeatureServer
- Layer: `World Airports` (`esriGeometryPoint`)
- Owner: `Jurjen_Rouwenhorst`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
