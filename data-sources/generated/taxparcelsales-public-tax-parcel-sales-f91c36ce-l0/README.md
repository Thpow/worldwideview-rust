# Tax Parcel Sales public — Tax Parcel Sales (Local Gov Deploy Nick P)

WorldWideView Rust data-source package for `arcgis.f91c36ce60f1.l0`.

ArcGIS FeatureServer layer 'Tax Parcel Sales' from 'TaxParcelSales_public'. A public view of qualified sales, or a a legally binding agreement between two parties, that results in the purchase or transfer of real property.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f91c36ce60f146ad921974a744066d6f
- Service: https://services7.arcgis.com/piPfTFmrV9d1DIvN/arcgis/rest/services/TaxParcelSales_public_e0308cdb241a475b98cfac75a39a2012/FeatureServer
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
