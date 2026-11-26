# Edible Duluth Orchards — Trees

WorldWideView Rust data-source package for `arcgis.f9b6b82783ad.l0`.

ArcGIS FeatureServer layer 'Trees' from 'Edible Duluth Orchards_WFL1'. Digitization of publicly available fruiting trees in Duluth and surrounding cities. This map was based off PDF files of known orchard locations provided by the City of Duluth. The purpose of this map is to create an easily accessible directory for the City of Duluth.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9b6b82783ad417ca655f5fc1e7b82b0
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/Edible_Duluth_Orchards_WFL1/FeatureServer
- Layer: `Trees` (`esriGeometryPoint`)
- Owner: `askel025_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
