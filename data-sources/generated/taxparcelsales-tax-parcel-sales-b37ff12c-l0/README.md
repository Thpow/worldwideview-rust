# Tax Parcel Sales

WorldWideView Rust data-source package for `arcgis.b37ff12ce9c7.l0`.

ArcGIS FeatureServer layer 'Tax Parcel Sales' from 'TaxParcelSales'. A feature layer used to store qualified sales, or a legally binding agreement between two parties, that results in the purchase or transfer of real property.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b37ff12ce9c743468ab0d181aae6337e
- Service: https://services7.arcgis.com/piPfTFmrV9d1DIvN/arcgis/rest/services/TaxParcelSales_e0308cdb241a475b98cfac75a39a2012/FeatureServer
- Layer: `Tax Parcel Sales` (`esriGeometryPoint`)
- Owner: `LocalGovDeployNickP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
