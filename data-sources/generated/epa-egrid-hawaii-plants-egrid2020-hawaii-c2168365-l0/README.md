# EPA eGRID Hawaii Plants — eGRID2020 Hawaii

WorldWideView Rust data-source package for `arcgis.c2168365200d.l0`.

ArcGIS FeatureServer layer 'eGRID2020_Hawaii' from 'EPA eGRID Hawaii Plants'. The Emissions & Generation Resource Integrated Database (eGRID) is a comprehensive inventory of environmental attributes of electric power systems. The preeminent source of air emission data for the electric power sector, eGRID is based on available plant-specific data for all U.S. electricity generating plants that provide power to the electric gr

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c2168365200d4a408734e570b1a64b38
- Service: https://services.arcgis.com/HQ0xoN0EzDPBOEci/arcgis/rest/services/EPA_eGRID_Hawaii_Plants/FeatureServer
- Layer: `eGRID2020_Hawaii` (`esriGeometryPoint`)
- Owner: `dbedt_mschafer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
