# Transit Accessible Eclipse Viewing — Sheet1

WorldWideView Rust data-source package for `arcgis.3f2826eb4c3d.l0`.

ArcGIS FeatureServer layer 'Sheet1' from 'Transit Accessible Eclipse Viewing'. Selected COTA-accessible public places in the path of totality during the solar eclipse on April 8, 2024. COTA is not affiliated with these locations. Please prepare for delays and traffic before and after the eclipse. For more information about the eclipse, visit the National Solar Observatory's website: https://nso.edu/for-public/eclipse-map-2024

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f2826eb4c3d48729ac207e8139ae92a
- Service: https://services6.arcgis.com/PyaYYixu3QuadcCe/arcgis/rest/services/Transit_Accessible_Public_Places/FeatureServer
- Layer: `Sheet1` (`esriGeometryPoint`)
- Owner: `neutzlingAJ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
